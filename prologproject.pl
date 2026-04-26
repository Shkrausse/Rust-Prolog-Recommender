% ============================================
% prologproject.pl – Knowledge-Based Movie Recommender
% ============================================

% ---------------------------
% Movie database
% Format: movie(Name, Director, Genre, Price, Rating)
% ---------------------------
movie('Inception', 'Nolan', 'Sci-Fi', 12, 8.8).
movie('Titanic', 'Cameron', 'Romance', 10, 7.8).
movie('Avengers', 'Whedon', 'Action', 15, 8.0).
movie('Interstellar', 'Nolan', 'Sci-Fi', 14, 8.6).
movie('The Dark Knight', 'Nolan', 'Action', 13, 9.0).
movie('Pulp Fiction', 'Tarantino', 'Crime', 11, 8.9).
movie('The Matrix', 'Wachowski', 'Sci-Fi', 12.5, 8.7).
movie('Forrest Gump', 'Zemeckis', 'Drama', 10.5, 8.8).
movie('The Shawshank Redemption', 'Darabont', 'Drama', 13.5, 9.3).
movie('Gladiator', 'Scott', 'Action', 12, 8.5).
movie('The Godfather', 'Coppola', 'Crime', 14, 9.2).
movie('Jurassic Park', 'Spielberg', 'Adventure', 11.5, 8.1).
movie('The Lion King', 'Allers', 'Animation', 9.5, 8.5).
movie('Fight Club', 'Fincher', 'Drama', 10, 8.8).


% ---------------------------
% Filter rules
% ---------------------------

% Director
match_director(none, _) :- !.           % ignore if user entered 'none'
match_director(D, D).                    % exact match otherwise

% Genre
match_genre(none, _) :- !.
match_genre(G, G).

% Max Price
match_price(none, _) :- !.              % ignore if 'none'
match_price(Max, Price) :- number(Max), Price =< Max.

% Min Rating
match_rating(none, _) :- !.
match_rating(Min, Rating) :- number(Min), Rating >= Min.

% ---------------------------
% Recommendation engine
% ---------------------------

recommend(Dir, Gen, MaxP, MinR, Results) :-
    findall(
        movie(Name, D, G, P, R),              % movie structure
        (
            movie(Name, D, G, P, R),          % iterate through movies
            match_director(Dir, D),
            match_genre(Gen, G),
            match_price(MaxP, P),
            match_rating(MinR, R)
        ),
        Results
    ).

% ---------------------------
% Sorting rules
% ---------------------------

% Sort by name (alphabetical)
sort_results(name, List, Sorted) :-
    sort(1, @=<, List, Sorted).

% Sort by price (ascending)
sort_results(price, List, Sorted) :-
    sort(4, @=<, List, Sorted).

% Sort by rating (descending)
sort_results(rating, List, Sorted) :-
    sort(5, @>=, List, Sorted).

% Default: no sorting
sort_results(_, List, List).

% ---------------------------
% Print results
% ---------------------------

print_list([]).  % base case

print_list([movie(N,D,G,P,R)|T]) :-
    write(N), write(' | '),
    write(D), write(' | '),
    write(G), write(' | $'),
    write(P), write(' | Rating: '),
    write(R), nl,
    print_list(T).

% ---------------------------
% Main loop (recursive)
% ---------------------------

main :-
    write('Enter director (or none): '), read(Dir),
    write('Enter genre (or none): '), read(Gen),
    write('Enter max price (or none): '), read(MaxP),
    write('Enter min rating (or none): '), read(MinR),
    write('Sort by (name/price/rating): '), read(SortKey),

    recommend(Dir, Gen, MaxP, MinR, Results),

    (
        Results = [] ->
            write('No matching movies found.'), nl
        ;
            sort_results(SortKey, Results, Sorted),
            print_list(Sorted)
    ),

    nl,
    main.  % recursive loop → keeps running until user interrupts